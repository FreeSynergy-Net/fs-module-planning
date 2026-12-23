//! The two commands of a lane record: `lane.set-color` and `lane.clear-color`.
//!
//! Pattern: Command (one function per command over the core) + Parse once at the edge (the text of the person becomes an `fs_types::Color`
//! here, and only its canonical text is stored). The lane is the RECORD of the command (its column id, as for `card.move` the card is);
//! the board comes as the argument `board` (name or id), because a column id is only unique inside its board. The id is never also an
//! argument. Only the lane is written (one board write with the revision that was read: a change by someone else in between is a conflict).

use fs_module_planning_tasks_core::{Boards, TaskRepo};
use fs_rpc::Underway;
use fs_types::{BasicValue, Color};

use crate::args::{Pairs, check_uid, take, text_args};
use crate::write::{
    BAD_ARGS, Done, Failure, INTERNAL, Ran, UNKNOWN_RECORD, board_named, boxed, to_problem,
};

/// The commands of a lane record, keys of the contract.
pub(crate) const LANE_COMMANDS: [&str; 2] = ["lane.set-color", "lane.clear-color"];
/// The arguments `lane.set-color` takes.
pub const LANE_SET_COLOR_ARGS: [&str; 2] = ["board", "color"];
/// The arguments `lane.clear-color` takes.
pub const LANE_CLEAR_COLOR_ARGS: [&str; 1] = ["board"];

/// `lane.set-color`: the lane `record` of `board` gets `color` (hex; a text that is not a colour is `bad-arguments` 400, nothing is written).
pub(crate) async fn set_color(
    underway: &Underway,
    repo: &TaskRepo,
    record: &str,
    args: &Pairs,
) -> Result<Ran, Failure> {
    let mut got = text_args(args, &LANE_SET_COLOR_ARGS)?;
    let text = take(&mut got, "color")?;
    let color = Color::parse(&text).map_err(|e| {
        boxed(
            BAD_ARGS,
            format!("`color` {text:?} is not a hex colour: {e:?}"),
            400,
        )
    })?;
    let board = take(&mut got, "board")?;
    edit(underway, repo, record, &board, Some(color), "lane-colored").await
}

/// `lane.clear-color`: the lane `record` of `board` has no colour any more.
pub(crate) async fn clear_color(
    underway: &Underway,
    repo: &TaskRepo,
    record: &str,
    args: &Pairs,
) -> Result<Ran, Failure> {
    let mut got = text_args(args, &LANE_CLEAR_COLOR_ARGS)?;
    let board = take(&mut got, "board")?;
    edit(underway, repo, record, &board, None, "lane-uncolored").await
}

async fn edit(
    underway: &Underway,
    repo: &TaskRepo,
    record: &str,
    board: &str,
    color: Option<Color>,
    text: &'static str,
) -> Result<Ran, Failure> {
    check_uid(record)?;
    let boards = repo.boards().await.map_err(to_problem)?;
    let entry = board_named(&boards, board)?.clone();
    let (id, read) = (entry.id, entry.revision());
    let mut stored = entry.board;
    let Some(column) = stored.columns.iter_mut().find(|c| c.id == record) else {
        return Err(boxed(
            UNKNOWN_RECORD,
            format!("no lane {record:?} on the board {board:?}"),
            404,
        ));
    };
    column.set_color(color);
    let repo = repo.clone();
    underway
        .run_to_end(async move { repo.board_edit(id, read, stored).await })
        .await
        .map_err(|e| boxed(INTERNAL, e.to_string(), 500))?
        .map_err(to_problem)?;
    Ok(Ran::Done(Done {
        record: record.to_owned(),
        text,
        head: None,
    }))
}

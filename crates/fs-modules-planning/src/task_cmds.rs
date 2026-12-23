//! The three task commands of `FormSource.invoke`: `card.move`, `task.create`, `task.delete` (split from `write.rs`, no change of behaviour).
//!
//! Pattern: Command (one function per command over the core) + Adapter (core errors as problems of the form source). The shared
//! pieces (the kinds of problem, `Ran`, `Done`, `board_named`, `task_of`, the argument lists) stay in `write.rs`.

use fs_module_planning_tasks_core::{Boards, Error, TaskRepo};
use fs_rpc::Underway;

use crate::args::{Pairs, check_uid, take, take_neighbour, text_args};
use crate::place::{create_placed, place};
use crate::write::{
    BAD_ARGS, CREATE_ARGS, Failure, INTERNAL, MOVE_ARGS, Ran, board_named, boxed, task_of,
    to_problem,
};

/// `card.move`: the card `uid` into `column` of the board `board`, right after the card `after` and right before the card `before` (record ids; none = the end).
pub(crate) async fn move_card(
    underway: &Underway,
    repo: &TaskRepo,
    uid: String,
    args: &Pairs,
    expect: Option<u64>,
) -> Result<Ran, Failure> {
    let mut got = text_args(args, &MOVE_ARGS)?;
    check_uid(&uid)?;
    let (board, column) = (take(&mut got, "board")?, take(&mut got, "column")?);
    let (after, before) = (
        take_neighbour(&mut got, "after"),
        take_neighbour(&mut got, "before"),
    );
    let boards = repo.boards().await.map_err(to_problem)?;
    let id = board_named(&boards, &board)?.id;
    task_of(repo, &uid).await?;
    let (repo, moved) = (repo.clone(), uid.clone());
    let outcome = underway
        .run_to_end(async move {
            let near = (after.as_deref(), before.as_deref());
            place(&repo, id, &moved, &column, near, expect).await
        })
        .await
        .map_err(|e| boxed(INTERNAL, e.to_string(), 500))?
        .map_err(to_problem)?;
    Ran::of(outcome, uid, "card-moved")
}

/// `task.create`: a task with `title`, put into `column` of `board` (none = the first column of the board) between `after` and `before` (none = the end). Board and column are checked before
/// anything is written; if the placing still fails (a conflict, a column or board that vanished in between), the new task is deleted
/// again (`create_placed`). A refused command leaves nothing behind, so a retry never makes the task twice.
pub(crate) async fn create_task(
    underway: &Underway,
    repo: &TaskRepo,
    record: &str,
    args: &Pairs,
) -> Result<Ran, Failure> {
    let mut got = text_args(args, &CREATE_ARGS)?;
    if !record.is_empty() {
        return Err(boxed(
            BAD_ARGS,
            "`record` must be empty for task.create",
            400,
        ));
    }
    let title = take(&mut got, "title")?.trim().to_owned();
    if title.is_empty() {
        return Err(boxed(BAD_ARGS, "`title` is empty", 400));
    }
    let column = take_neighbour(&mut got, "column");
    let board = take_neighbour(&mut got, "board");
    let (after, before) = (
        take_neighbour(&mut got, "after"),
        take_neighbour(&mut got, "before"),
    );
    let boards = repo.boards().await.map_err(to_problem)?;
    // `lane` is optional on `create` (forms.txt): without it exactly ONE board is meant; none or several is refused with the reason
    let board = match board {
        Some(name) => name,
        None => match boards.as_slice() {
            [only] => only.board.name.clone(),
            [] => {
                return Err(boxed(
                    BAD_ARGS,
                    "`board` is missing and there is no board to put the card on",
                    400,
                ));
            }
            _ => {
                let names: Vec<&str> = boards.iter().map(|b| b.board.name.as_str()).collect();
                let why = format!(
                    "`board` is missing and there are several boards ({}): name one",
                    names.join(", ")
                );
                return Err(boxed(BAD_ARGS, why, 400));
            }
        },
    };
    let entry = board_named(&boards, &board)?;
    // `column` is optional on create: without it (or empty) the card goes into the FIRST column of the board; a board without columns
    // is refused with the reason, a named column that the board does not have is refused as before
    let column = if let Some(named) = column {
        if !entry.board.columns.iter().any(|c| c.id == named) {
            return Err(to_problem(Error::Rejected(format!("no column {named:?}"))));
        }
        named
    } else if let Some(first) = entry.board.columns.first() {
        first.id.clone()
    } else {
        let why = format!("`column` is missing and the board {board:?} has no column");
        return Err(boxed(BAD_ARGS, why, 400));
    };
    let (id, repo) = (entry.id, repo.clone());
    let (uid, outcome) = underway
        .run_to_end(async move {
            let near = (after.as_deref(), before.as_deref());
            Box::pin(create_placed(&repo, id, title, &column, near)).await
        })
        .await
        .map_err(|e| boxed(INTERNAL, e.to_string(), 500))?
        .map_err(to_problem)?;
    Ran::of(outcome, uid, "task-created")
}

/// `task.delete`: the task `uid` and nothing else; it takes no argument.
pub(crate) async fn delete_task(
    underway: &Underway,
    repo: &TaskRepo,
    uid: &str,
    args: &Pairs,
    expect: Option<u64>,
) -> Result<Ran, Failure> {
    text_args(args, &[])?;
    let id = task_of(repo, uid).await?.id;
    let repo = repo.clone();
    let outcome = underway
        .run_to_end(async move { repo.delete_checked(id, expect).await })
        .await
        .map_err(|e| boxed(INTERNAL, e.to_string(), 500))?
        .map_err(to_problem)?;
    Ran::of(outcome, String::new(), "task-deleted")
}

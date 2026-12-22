//! The three commands of a board: `board.create`, `board.rename`, `board.delete` (split from `write.rs`).
//!
//! Pattern: Command (one function per command over the core) + Optimistic Lock (a rename is written with the revision it was read with).
//! A board is named by its id or its name (`board_named`); the answer of a create is the id of the new board. A delete takes the board
//! only: its tasks stay (`Boards::board_delete`), and the host asks first (`access` delete with a `question` in `catalog/commands.json`).
//! Who may delete is `PlanningRules` (only the owner of the store), not decided here.

use fs_module_planning_tasks_core::model::Board;
use fs_module_planning_tasks_core::{Boards, TaskRepo};
use fs_rpc::Underway;

use crate::args::{Pairs, check_uid, take, text_args};
use crate::write::{BAD_ARGS, Done, Failure, INTERNAL, Ran, board_named, boxed, to_problem};

/// The commands of a board, keys of the contract.
pub(crate) const BOARD_COMMANDS: [&str; 3] = ["board.create", "board.rename", "board.delete"];
/// The commands on ONE board record, and on the SET of boards (a new board).
pub(crate) const BOARD_RECORD_COMMANDS: [&str; 2] = ["board.rename", "board.delete"];
pub(crate) const BOARD_SET_COMMANDS: [&str; 1] = ["board.create"];
/// The arguments `board.create` takes.
pub const BOARD_CREATE_ARGS: [&str; 2] = ["name", "label"];
/// The arguments `board.rename` takes.
pub const BOARD_RENAME_ARGS: [&str; 1] = ["name"];

fn done(record: String, text: &'static str) -> Ran {
    Ran::Done(Done {
        record,
        text,
        head: None,
    })
}

/// `board.create`: a board `name` with the standard columns, on the tasks that carry `label` (none: every task). Works on an empty store.
/// `record` must be empty. The name cannot be empty (the core judges it, `rejected` 422).
pub(crate) async fn create_board(
    underway: &Underway,
    repo: &TaskRepo,
    record: &str,
    args: &Pairs,
) -> Result<Ran, Failure> {
    let mut got = text_args(args, &BOARD_CREATE_ARGS)?;
    if !record.is_empty() {
        return Err(boxed(
            BAD_ARGS,
            "`record` must be empty for board.create",
            400,
        ));
    }
    let name = take(&mut got, "name")?;
    let label = got.remove("label").filter(|l| !l.trim().is_empty());
    let repo = repo.clone();
    let entry = underway
        .run_to_end(async move { repo.board_create(&name, label.as_deref()).await })
        .await
        .map_err(|e| boxed(INTERNAL, e.to_string(), 500))?
        .map_err(to_problem)?;
    Ok(done(entry.id.to_string(), "board-created"))
}

/// `board.rename`: the board `record` (id or name) gets the new `name`; columns, label and places stay. Written with the revision that
/// was read: a change by someone else in between is a conflict (409), never a lost update.
pub(crate) async fn rename_board(
    underway: &Underway,
    repo: &TaskRepo,
    record: &str,
    args: &Pairs,
) -> Result<Ran, Failure> {
    let mut got = text_args(args, &BOARD_RENAME_ARGS)?;
    check_uid(record)?;
    let name = take(&mut got, "name")?.trim().to_owned();
    if name.is_empty() {
        return Err(boxed(BAD_ARGS, "`name` is empty", 400));
    }
    let boards = repo.boards().await.map_err(to_problem)?;
    let entry = board_named(&boards, record)?.clone();
    let (repo, id, read) = (repo.clone(), entry.id, entry.revision());
    let board = Board {
        name,
        ..entry.board
    };
    underway
        .run_to_end(async move { repo.board_edit(id, read, board).await })
        .await
        .map_err(|e| boxed(INTERNAL, e.to_string(), 500))?
        .map_err(to_problem)?;
    Ok(done(id.to_string(), "board-renamed"))
}

/// `board.delete`: the board `record` (id or name) and nothing else; it takes no argument, the tasks stay.
pub(crate) async fn delete_board(
    underway: &Underway,
    repo: &TaskRepo,
    record: &str,
    args: &Pairs,
) -> Result<Ran, Failure> {
    text_args(args, &[])?;
    check_uid(record)?;
    let boards = repo.boards().await.map_err(to_problem)?;
    let id = board_named(&boards, record)?.id;
    let repo = repo.clone();
    underway
        .run_to_end(async move { repo.board_delete(id).await })
        .await
        .map_err(|e| boxed(INTERNAL, e.to_string(), 500))?
        .map_err(to_problem)?;
    Ok(done(String::new(), "board-deleted"))
}

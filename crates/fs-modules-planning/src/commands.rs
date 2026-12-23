//! The commands of `catalog/commands.json` by their key, on a handle that already writes as the connection.
//!
//! Pattern: Command (a key picks one command over the core; Factory Method by key). `PlanningCore::apply` runs it (the rights were asked by `Guarded` before).

use fs_module_planning_tasks_core::TaskRepo;
use fs_rpc::Underway;

use crate::args::Pairs;
use crate::board_cmds::{create_board, delete_board, rename_board};
use crate::edit::edit_task;
use crate::lane_cmds::{clear_color, set_color};
use crate::lane_cost_cmds::{clear_measure, set_measure};
use crate::lane_delete_cmd::delete_lane;
use crate::lane_order_cmds::{add_lane, move_lane};
use crate::task_cmds::{create_task, delete_task, move_card};
use crate::write::{Failure, Ran, UNKNOWN_COMMAND, boxed};

/// Run `command` for `record` with `args` (read strictly here); `expect` is the `rev` the caller saw. Rights are not asked here.
pub(crate) async fn dispatch(
    repo: &TaskRepo,
    underway: &Underway,
    command: &str,
    record: String,
    args: &Pairs,
    expect: Option<u64>,
) -> Result<Ran, Failure> {
    match command {
        "card.move" => move_card(underway, repo, record, args, expect).await,
        "task.create" => create_task(underway, repo, &record, args).await,
        "task.delete" => delete_task(underway, repo, &record, args, expect).await,
        "task.edit" => edit_task(underway, repo, &record, args, expect).await,
        "board.create" => create_board(underway, repo, &record, args).await,
        "board.rename" => rename_board(underway, repo, &record, args).await,
        "board.delete" => delete_board(underway, repo, &record, args).await,
        "lane.set-color" => set_color(underway, repo, &record, args).await,
        "lane.clear-color" => clear_color(underway, repo, &record, args).await,
        "lane.add" => add_lane(underway, repo, &record, args).await,
        "lane.move" => move_lane(underway, repo, &record, args).await,
        "lane.set-measure" => set_measure(underway, repo, &record, args).await,
        "lane.clear-measure" => clear_measure(underway, repo, &record, args).await,
        "lane.delete" => delete_lane(underway, repo, &record, args).await,
        other => Err(boxed(UNKNOWN_COMMAND, format!("no command {other:?}"), 404)),
    }
}

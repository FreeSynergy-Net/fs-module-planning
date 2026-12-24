//! The table of the doors and one call of each.
//!
//! Pattern: Command table (a name picks one call of the contract).

use fs_kernel_interfaces::tasks_capnp::{boards, items, tasks};
use fs_module_planning_tasks_core::Task;

use crate::world::World;

/// The methods of the contract the service serves, with the command keys each one needs.
pub const DOORS: [(&str, &[&str]); 11] = [
    ("items.create", &["task.create"]),
    ("items.edit", &["task.edit"]),
    ("items.get", &["form.read"]),
    ("items.getByUid", &["form.read"]),
    ("items.delete", &["task.delete"]),
    ("items.list", &["form.read"]),
    ("boards.create", &["board.create"]),
    ("boards.list", &["form.read"]),
    ("boards.layout", &["form.read"]),
    (
        "boards.editColumns",
        &["column.create", "column.limit", "card.move"],
    ),
    ("boards.moveCard", &["card.move"]),
];

fn set_id(mut out: fs_kernel_interfaces::common_capnp::uuid::Builder<'_>, id: uuid::Uuid) {
    let (hi, lo) = id.as_u64_pair();
    out.set_hi(hi);
    out.set_lo(lo);
}

/// One call of `door`; the answer is the error text, if any.
pub async fn call(tasks: &tasks::Client, world: &World, door: &str) -> Result<(), String> {
    let items: items::Client = tasks.items_request().send().pipeline.get_items();
    let boards: boards::Client = tasks.boards_request().send().pipeline.get_boards();
    let task = Task::new("new").to_value().to_string();
    let done = match door {
        "items.create" => {
            let mut r = items.create_request();
            r.get().set_jscalendar(task.as_str());
            r.send().promise.await.map(drop)
        }
        "items.edit" => {
            let mut r = items.edit_request();
            set_id(r.get().init_id(), world.task);
            r.get().set_jscalendar(task.as_str());
            r.send().promise.await.map(drop)
        }
        "items.get" => {
            let mut r = items.get_request();
            set_id(r.get().init_id(), world.task);
            r.send().promise.await.map(drop)
        }
        "items.getByUid" => {
            let mut r = items.get_by_uid_request();
            r.get().set_uid(world.uid.as_str());
            r.send().promise.await.map(drop)
        }
        "items.delete" => {
            let mut r = items.delete_request();
            set_id(r.get().init_id(), world.task);
            r.send().promise.await.map(drop)
        }
        "items.list" => items.list_request().send().promise.await.map(drop),
        "boards.create" => {
            let mut r = boards.create_request();
            r.get().set_name("second");
            r.send().promise.await.map(drop)
        }
        "boards.list" => boards.list_request().send().promise.await.map(drop),
        "boards.layout" => {
            let mut r = boards.layout_request();
            set_id(r.get().init_id(), world.board);
            r.send().promise.await.map(drop)
        }
        "boards.editColumns" => {
            let mut r = boards.edit_columns_request();
            set_id(r.get().init_id(), world.board);
            // a stale revision: past the door it is a conflict of the store, never `forbidden`
            r.get().set_revision(0);
            let mut c = r.get().init_columns(1).get(0);
            c.set_id("only");
            c.set_name("only");
            r.send().promise.await.map(drop)
        }
        "boards.moveCard" => {
            let mut r = boards.move_card_request();
            set_id(r.get().init_id(), world.board);
            r.get().set_uid(world.uid.as_str());
            r.get().set_column("todo");
            r.get().set_index(-1);
            r.send().promise.await.map(drop)
        }
        other => panic!("no door {other}"),
    };
    done.map_err(|e| e.to_string())
}

/// Whether the door refused (the problem `forbidden`); any other error is past the door.
pub fn refused(answer: &Result<(), String>) -> bool {
    answer
        .as_ref()
        .is_err_and(|e| e.contains("/problems/forbidden"))
}

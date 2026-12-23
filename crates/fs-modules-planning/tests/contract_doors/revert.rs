//! What a contract door writes can be taken back only if its call has ONE command key to name it with.
//!
//! Pattern: Scenario test (given a call of one key and a call of several, when their changes are taken back, then only the first is
//! let in).

use fs_interfaces::module::{Actor, Caller, Context, ModuleCore, admit_revert};
use fs_module_planning::PlanningCore;
use fs_module_planning_tasks_core::Boards as _;
use tokio::task::LocalSet;

use crate::calls::call;
use crate::world::{World, plain, service, world};

async fn newest(world: &World) -> String {
    let heads = world
        .repo
        .changes_of(&fs_objects::ChangeFilter::default())
        .await
        .unwrap();
    heads.last().unwrap().id.as_uuid().to_string()
}

fn cx(world: &World) -> Context {
    let who = Caller::Connection {
        system_id: "owner".into(),
        system_name: None,
    };
    Context::from_connection(who, Actor::Person, world.repo.owner().clone())
}

#[tokio::test(flavor = "current_thread")]
async fn a_call_of_several_keys_leaves_a_change_nobody_takes_back() {
    LocalSet::new()
        .run_until(Box::pin(async {
            let world = world().await;
            let mut planning = service(&world, &[]);
            let tasks = plain(&mut planning, "owner");
            let core = PlanningCore::new(world.repo.clone());
            let cx = cx(&world);

            // one key: the change is named and let in
            assert_eq!(call(&tasks, &world, "items.create").await, Ok(()));
            let one = newest(&world).await;
            let named = core.command_of(&cx, &one).await.unwrap();
            assert_eq!(named.as_deref(), Some("task.create"));
            assert!(admit_revert(&core, &cx, &one).await.is_ok());

            // several keys: `editColumns` with the revision the board has now
            let board = world.repo.boards().await.unwrap().remove(0);
            let boards = tasks.boards_request().send().pipeline.get_boards();
            let mut request = boards.edit_columns_request();
            let (hi, lo) = world.board.as_u64_pair();
            let mut id = request.get().init_id();
            id.set_hi(hi);
            id.set_lo(lo);
            request.get().set_revision(board.revision().get());
            // the four columns stay (a lane that holds cards is not taken away); the call renames one
            let mut columns = request.get().init_columns(4);
            for (at, id) in (0u32..).zip(["todo", "doing", "done", "closed"]) {
                let mut column = columns.reborrow().get(at);
                column.set_id(id);
                column.set_name(if id == "todo" { "renamed" } else { id });
            }
            request.send().promise.await.unwrap();
            let several = newest(&world).await;
            assert_ne!(several, one, "the call wrote a change");
            assert_eq!(core.command_of(&cx, &several).await.unwrap(), None);
            assert!(admit_revert(&core, &cx, &several).await.is_err());
        }))
        .await;
}

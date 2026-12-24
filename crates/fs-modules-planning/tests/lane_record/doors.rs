//! The lane record through the contract door and with a board name that two boards share (split from `main.rs`, no change).
//!
//! Pattern: Contract test (the rows of the cut CUT-lane-object-color-2026-12-23).

use fs_kernel_interfaces::formsource_capnp::form_source;
use fs_module_planning_tasks_core::Boards;
use tokio::task::LocalSet;

use super::common::{call, serve_repo};
use super::world;

#[tokio::test(flavor = "current_thread")]
async fn a_write_through_the_contract_door_keeps_the_colour_and_the_order_keys() {
    use fs_kernel_interfaces::tasks_capnp::tasks;
    let dir = tempfile::Builder::new().prefix("fs").tempdir().unwrap();
    LocalSet::new()
        .run_until(Box::pin(async {
            let (socket, _stop, repo) = serve_repo(dir.path()).await;
            let source = fs_rpc::connect::<form_source::Client>(&socket)
                .await
                .unwrap();
            repo.board_create("work", None).await.unwrap();
            let args = [("board", "work"), ("color", "#0a0b0c")];
            call(&source.client, "lane.set-color", "done", &args)
                .await
                .unwrap();
            let measure = [
                ("board", "work"),
                ("name", "multiplier"),
                ("measure", "1.5 ucum:1"),
            ];
            call(&source.client, "lane.set-measure", "done", &measure)
                .await
                .unwrap();
            let entry = repo.boards().await.unwrap().remove(0);
            let ranks: Vec<String> = entry.board.columns.iter().map(|c| c.rank.clone()).collect();
            // the contract knows neither colour nor key: a client that renames a lane must not wipe them
            let client = fs_rpc::connect::<tasks::Client>(&socket).await.unwrap();
            let boards = client.client.boards_request().send().pipeline.get_boards();
            let mut request = boards.edit_columns_request();
            let uuid: uuid::Uuid = entry.id.to_string().parse().unwrap();
            let (hi, lo) = uuid.as_u64_pair();
            let mut id = request.get().init_id();
            id.set_hi(hi);
            id.set_lo(lo);
            request.get().set_revision(entry.revision().get());
            let mut columns = request.get().init_columns(4);
            for (at, id) in (0u32..).zip(["todo", "doing", "done", "closed"]) {
                let mut column = columns.reborrow().get(at);
                column.set_id(id);
                column.set_name(if id == "todo" { "renamed" } else { id });
            }
            request.send().promise.await.unwrap();
            let after = repo.boards().await.unwrap().remove(0);
            assert_eq!(after.board.columns[0].name, "renamed");
            assert_eq!(after.board.columns[2].color.as_deref(), Some("#0a0b0c"));
            assert!(
                after.board.columns[2].multiplier.is_some(),
                "the cost fields stay too"
            );
            let kept: Vec<String> = after.board.columns.iter().map(|c| c.rank.clone()).collect();
            assert_eq!(kept, ranks, "no key is rewritten");
        }))
        .await;
}

#[tokio::test(flavor = "current_thread")]
async fn a_board_name_two_boards_share_is_refused_as_ambiguous_with_the_count_only() {
    let dir = tempfile::Builder::new().prefix("fs").tempdir().unwrap();
    LocalSet::new()
        .run_until(Box::pin(async {
            let (_keep, source, repo) = world(dir.path()).await;
            let second = repo.board_create("work", None).await.unwrap();
            let args = [("board", "work"), ("color", "#f00")];
            let (kind, why) = call(&source, "lane.set-color", "todo", &args)
                .await
                .unwrap_err();
            assert_eq!(kind, "form-source-unknown-scope", "{why}");
            assert!(why.contains("2 boards"), "{why}");
            assert!(
                !why.contains(&second.id.to_string()),
                "no id of another board: {why}"
            );
            for entry in repo.boards().await.unwrap() {
                assert!(
                    entry.board.columns.iter().all(|c| c.color.is_none()),
                    "nothing was written"
                );
            }
            // the id of one board is not ambiguous
            let second_id = second.id.to_string();
            let args = [("board", second_id.as_str()), ("color", "#f00")];
            call(&source, "lane.set-color", "todo", &args)
                .await
                .unwrap();
            let colored = repo
                .boards()
                .await
                .unwrap()
                .iter()
                .filter(|e| e.board.columns[0].color.is_some())
                .count();
            assert_eq!(colored, 1);
        }))
        .await;
}

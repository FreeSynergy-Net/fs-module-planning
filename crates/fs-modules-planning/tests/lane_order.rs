//! `lane.add` and `lane.move` over the service: one key is written, the neighbours are computed from the keys, nothing else moves.
//!
//! Pattern: Contract test (the rows of the cut CUT-lane-object-color-2026-12-23: add, move keep the order total).
#![cfg(unix)]

mod common;

use common::{call, field, page, serve_repo};
use fs_kernel_interfaces::formsource_capnp::form_source;
use fs_module_planning_tasks_core::Boards;
use tokio::task::LocalSet;

const SCOPE: &str = "lanes:column:work";

async fn ids(source: &form_source::Client) -> Vec<String> {
    let rows = page(source, "rows@1.1.0", SCOPE).await.unwrap();
    rows.into_iter().map(|r| r.0).collect()
}

#[tokio::test(flavor = "current_thread")]
async fn add_puts_a_lane_between_two_and_writes_only_its_own_key() {
    let dir = tempfile::Builder::new().prefix("fs").tempdir().unwrap();
    LocalSet::new()
        .run_until(Box::pin(async {
            let (socket, _stop, repo) = serve_repo(dir.path()).await;
            let source = fs_rpc::connect::<form_source::Client>(&socket)
                .await
                .unwrap();
            repo.board_create("work", None).await.unwrap();
            let ranks = |repo: &std::sync::Arc<fs_module_planning_tasks_core::TaskRepo>| {
                let repo = repo.clone();
                async move {
                    let b = repo.boards().await.unwrap().remove(0).board;
                    b.columns
                        .into_iter()
                        .map(|c| (c.id, c.rank))
                        .collect::<Vec<_>>()
                }
            };
            let before = ranks(&repo).await;
            let args = [
                ("board", "work"),
                ("name", "In Review!"),
                ("after", "doing"),
            ];
            let made = call(&source.client, "lane.add", "", &args).await.unwrap();
            assert_eq!(made, "in-review", "the id is made from the name");
            assert_eq!(
                ids(&source.client).await,
                ["todo", "doing", "in-review", "done", "closed"]
            );
            let after = ranks(&repo).await;
            for (id, rank) in &before {
                assert_eq!(
                    after.iter().find(|(i, _)| i == id).unwrap().1,
                    *rank,
                    "{id} is not written"
                );
            }
            let rows = page(&source.client, "rows@1.1.0", SCOPE).await.unwrap();
            let lane = rows.iter().find(|r| r.0 == "in-review").unwrap();
            assert_eq!(
                (field(lane, "after"), field(lane, "before")),
                ("doing", "done")
            );
            // first place, a second lane with the same id, a lane to come after that is not there, a name without a letter
            let first = [("board", "work"), ("name", "Ideas"), ("after", "")];
            call(&source.client, "lane.add", "", &first).await.unwrap();
            assert_eq!(ids(&source.client).await[0], "ideas");
            let twice = [("board", "work"), ("name", "ideas")];
            let (kind, _) = call(&source.client, "lane.add", "", &twice)
                .await
                .unwrap_err();
            assert_eq!(kind, "form-source-rejected");
            let nowhere = [("board", "work"), ("name", "X"), ("after", "nowhere")];
            let (kind, _) = call(&source.client, "lane.add", "", &nowhere)
                .await
                .unwrap_err();
            assert_eq!(kind, "form-source-rejected");
            let blank = [("board", "work"), ("name", " !? ")];
            let (kind, _) = call(&source.client, "lane.add", "", &blank)
                .await
                .unwrap_err();
            assert_eq!(kind, "form-source-bad-arguments");
            let (kind, _) = call(&source.client, "lane.add", "todo", &first)
                .await
                .unwrap_err();
            assert_eq!(
                kind, "form-source-bad-arguments",
                "the record of an add must be empty"
            );
        }))
        .await;
}

#[tokio::test(flavor = "current_thread")]
async fn move_writes_only_the_key_of_the_moved_lane_and_refuses_what_is_not_there() {
    let dir = tempfile::Builder::new().prefix("fs").tempdir().unwrap();
    LocalSet::new()
        .run_until(Box::pin(async {
            let (socket, _stop, repo) = serve_repo(dir.path()).await;
            let source = fs_rpc::connect::<form_source::Client>(&socket)
                .await
                .unwrap();
            repo.board_create("work", None).await.unwrap();
            let read = |repo: std::sync::Arc<fs_module_planning_tasks_core::TaskRepo>| async move {
                let b = repo.boards().await.unwrap().remove(0).board;
                b.columns
                    .into_iter()
                    .map(|c| (c.id, c.rank))
                    .collect::<Vec<_>>()
            };
            let before = read(repo.clone()).await;
            let args = [("board", "work"), ("after", "todo")];
            call(&source.client, "lane.move", "closed", &args)
                .await
                .unwrap();
            assert_eq!(
                ids(&source.client).await,
                ["todo", "closed", "doing", "done"]
            );
            let after = read(repo.clone()).await;
            for (id, rank) in before.iter().filter(|(i, _)| i != "closed") {
                assert_eq!(
                    after.iter().find(|(i, _)| i == id).unwrap().1,
                    *rank,
                    "{id}"
                );
            }
            let first = [("board", "work"), ("after", "")];
            call(&source.client, "lane.move", "done", &first)
                .await
                .unwrap();
            assert_eq!(ids(&source.client).await[0], "done");
            let rows = page(&source.client, "rows@1.1.0", SCOPE).await.unwrap();
            assert_eq!(
                (field(&rows[0], "after"), field(&rows[0], "before")),
                ("", "todo")
            );
            let (kind, _) = call(&source.client, "lane.move", "nowhere", &first)
                .await
                .unwrap_err();
            assert_eq!(kind, "form-source-unknown-record");
            let itself = [("board", "work"), ("after", "done")];
            let (kind, _) = call(&source.client, "lane.move", "done", &itself)
                .await
                .unwrap_err();
            assert_eq!(kind, "form-source-rejected");
            let behind = [("board", "work"), ("after", "nowhere")];
            let (kind, _) = call(&source.client, "lane.move", "done", &behind)
                .await
                .unwrap_err();
            assert_eq!(kind, "form-source-rejected");
            assert_eq!(
                ids(&source.client).await[0],
                "done",
                "a refused move changes nothing"
            );
        }))
        .await;
}

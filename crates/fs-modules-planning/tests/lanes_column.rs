//! The axis `column` of `lanes:<axis>[:<board>]` (`rows@1.1.0`, type `Lane`): the columns of one board in layout order, named by their
//! NAME, also the empty ones; no board is refused; `card.move` into an unknown column is refused like `task.create`.
//!
//! Pattern: Projection (the layout of the board as records; the frontend turns them into a choice).
#![cfg(unix)]

mod common;

use common::{call, field, page, serve, serve_repo};
use fs_kernel_interfaces::formsource_capnp::form_source;
use fs_kernel_interfaces::tasks_capnp::tasks;
use fs_module_planning_tasks_core::Boards;
use tokio::task::LocalSet;

const ROWS: &str = "rows@1.1.0";

async fn add_board(socket: &fs_rpc::Reach, name: &str) {
    let tasks = fs_rpc::connect::<tasks::Client>(socket).await.unwrap();
    let boards = tasks.client.boards_request().send().pipeline.get_boards();
    let mut create = boards.create_request();
    create.get().set_name(name);
    create.send().promise.await.unwrap();
}

#[tokio::test(flavor = "current_thread")]
async fn columns_come_by_id_or_name_with_their_names_also_empty_ones() {
    let dir = tempfile::Builder::new().prefix("fs").tempdir().unwrap();
    LocalSet::new()
        .run_until(Box::pin(async {
            let (socket, _stop, repo) = serve_repo(dir.path()).await;
            let source = fs_rpc::connect::<form_source::Client>(&socket)
                .await
                .unwrap();
            add_board(&socket, "work").await;
            let entry = repo.boards().await.unwrap().remove(0);
            // every column is empty here (no card): they are listed all the same
            for board in [entry.id.to_string().as_str(), "work"] {
                let scope = format!("lanes:column:{board}");
                let rows = page(&source.client, ROWS, &scope).await.unwrap();
                let got: Vec<(&str, &str, &str)> = rows
                    .iter()
                    .map(|r| (r.0.as_str(), field(r, "label"), field(r, "order")))
                    .collect();
                assert_eq!(
                    got,
                    [
                        ("todo", "To do", "0"),
                        ("doing", "In progress", "1"),
                        ("done", "Done", "2"),
                        ("closed", "Closed", "3"),
                    ],
                    "{scope}"
                );
                assert_eq!(field(&rows[0], "axis"), "column");
            }
        }))
        .await;
}

#[tokio::test(flavor = "current_thread")]
async fn columns_without_a_board_or_of_an_unknown_board_are_refused() {
    let dir = tempfile::Builder::new().prefix("fs").tempdir().unwrap();
    LocalSet::new()
        .run_until(async {
            let (socket, _stop) = serve(dir.path()).await;
            let source = fs_rpc::connect::<form_source::Client>(&socket)
                .await
                .unwrap();
            add_board(&socket, "work").await;
            for scope in ["lanes:column", "lanes:column:", "lanes:column:nowhere"] {
                let err = page(&source.client, ROWS, scope).await.unwrap_err();
                assert!(
                    err.to_string().contains("form-source-unknown-scope"),
                    "{scope}: {err}"
                );
            }
            let err = page(&source.client, ROWS, "lanes:column")
                .await
                .unwrap_err();
            assert!(err.to_string().contains("needs a board"), "{err}");
        })
        .await;
}

#[tokio::test(flavor = "current_thread")]
async fn card_move_into_an_unknown_column_is_refused_and_the_card_stays() {
    let dir = tempfile::Builder::new().prefix("fs").tempdir().unwrap();
    LocalSet::new()
        .run_until(async {
            let (socket, _stop) = serve(dir.path()).await;
            let source = fs_rpc::connect::<form_source::Client>(&socket)
                .await
                .unwrap();
            add_board(&socket, "work").await;
            let uid = call(
                &source.client,
                "task.create",
                "",
                &[("title", "Probe"), ("board", "work"), ("column", "todo")],
            )
            .await
            .unwrap();
            let (kind, why) = call(
                &source.client,
                "card.move",
                &uid,
                &[("board", "work"), ("column", "nowhere")],
            )
            .await
            .unwrap_err();
            assert_eq!(kind, "form-source-rejected", "{why}");
            let rows = page(&source.client, "cards-in-columns@1.4.0", "work")
                .await
                .unwrap();
            assert!(rows.iter().all(|r| field(r, "column") != "nowhere"));
        })
        .await;
}

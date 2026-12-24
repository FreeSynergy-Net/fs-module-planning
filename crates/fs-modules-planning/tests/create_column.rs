//! `task.create` without `column`: the card goes into the FIRST column of the board; a named column that does not exist is still refused;
//! `card.move` keeps `column` required.
#![cfg(unix)]

mod common;

use common::{call, field, page, serve};
use fs_kernel_interfaces::formsource_capnp::form_source;
use fs_kernel_interfaces::tasks_capnp::tasks;
use fs_module_planning::FORM_CARDS;
use tokio::task::LocalSet;

async fn add_board(socket: &fs_rpc::Reach, name: &str) {
    let tasks = fs_rpc::connect::<tasks::Client>(socket).await.unwrap();
    let boards = tasks.client.boards_request().send().pipeline.get_boards();
    let mut create = boards.create_request();
    create.get().set_name(name);
    create.send().promise.await.unwrap();
}

#[tokio::test(flavor = "current_thread")]
async fn create_without_column_takes_the_first_column_and_a_wrong_one_is_still_refused() {
    let dir = tempfile::Builder::new().prefix("fs").tempdir().unwrap();
    LocalSet::new()
        .run_until(async {
            let (socket, _stop) = serve(dir.path()).await;
            let source = fs_rpc::connect::<form_source::Client>(&socket)
                .await
                .unwrap();
            add_board(&socket, "work").await;

            // no column: the first column of the board (todo)
            let uid = call(
                &source.client,
                "task.create",
                "",
                &[("title", "Probe"), ("board", "work")],
            )
            .await
            .unwrap();
            let rows = page(&source.client, FORM_CARDS, "work").await.unwrap();
            assert_eq!(rows.len(), 1);
            assert_eq!(field(&rows[0], "title"), "Probe");
            assert_eq!(field(&rows[0], "column"), "todo");

            // an empty column counts as missing
            call(
                &source.client,
                "task.create",
                "",
                &[("title", "Two"), ("board", "work"), ("column", "")],
            )
            .await
            .unwrap();
            let rows = page(&source.client, FORM_CARDS, "work").await.unwrap();
            assert_eq!(rows.len(), 2);
            assert!(rows.iter().all(|r| field(r, "column") == "todo"));

            // a named column the board does not have: refused, nothing is written
            let (kind, why) = call(
                &source.client,
                "task.create",
                "",
                &[("title", "Bad"), ("board", "work"), ("column", "nowhere")],
            )
            .await
            .unwrap_err();
            assert_eq!(kind, "form-source-rejected", "{why}");
            assert!(why.contains("no column"), "{why}");
            assert_eq!(
                page(&source.client, FORM_CARDS, "work")
                    .await
                    .unwrap()
                    .len(),
                2
            );

            // card.move keeps `column` required
            let (kind, why) = call(&source.client, "card.move", &uid, &[("board", "work")])
                .await
                .unwrap_err();
            assert_eq!(kind, "form-source-bad-arguments", "{why}");
            assert!(why.contains("column"), "{why}");
        })
        .await;
}
